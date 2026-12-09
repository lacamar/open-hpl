#include "LuxInputHost.h"

#include "LuxPlayer.h"
#include "LuxPlayerState.h"
#include "LuxPlayerHelpers.h"
#include "LuxPreMenu.h"
#include "LuxMainMenu.h"
#include "LuxCredits.h"
#include "LuxDemoEnd.h"
#include "LuxInventory.h"
#include "LuxJournal.h"
#include "LuxMessageHandler.h"
#include "LuxMapHandler.h"
#include "LuxMap.h"
#include "LuxSaveHandler.h"
#include "LuxEffectHandler.h"
#include "LuxConfigHandler.h"
#include "LuxLoadScreenHandler.h"
#include "LuxDebugHandler.h"
#include "LuxInputHandler.h"
#include "LuxA12bDump.h"

#include <stdarg.h>
#include <stdio.h>

static iGamepad *gpPad = NULL;

static void OhplInLog(const char *fmt, ...)
{
	if(ohpl_in_dump_enabled() == false) return;
	char sBuf[1024];
	va_list ap;
	va_start(ap, fmt);
	int lLen = vsnprintf(sBuf, sizeof(sBuf), fmt, ap);
	va_end(ap);
	if(lLen > 0) ohpl_in_dump_log((const unsigned char*)sBuf, lLen < (int)sizeof(sBuf) ? lLen : sizeof(sBuf) - 1);
}

iGamepad *OhplInPad() { return gpPad; }

//-----------------------------------------------------------------------

bool OhplInTrig(int alKind, int alAction)
{
	cInput *pInput = gpBase->mpEngine->GetInput();
	switch(alKind)
	{
	case 0: return pInput->BecameTriggerd(alAction);
	case 1: return pInput->WasTriggerd(alAction);
	case 2: return pInput->IsTriggerd(alAction);
	}
	return pInput->DoubleTriggerd(alAction, 0.3f);
}

//-----------------------------------------------------------------------

static cVector2l gvMouseRel;
static bool gbMouseRelTaken = false;

void OhplInBeginUpdate() { gbMouseRelTaken = false; }

static const cVector2l& MouseRelThisUpdate(cInput *apInput)
{
	if(gbMouseRelTaken == false)
	{
		gvMouseRel = apInput->GetMouse()->GetRelPosition();
		gbMouseRelTaken = true;
	}
	return gvMouseRel;
}

double OhplInVal(int alWhat, int alIdx)
{
	cInput *pInput = gpBase->mpEngine->GetInput();
	switch(alWhat)
	{
	case eInVal_MouseAnyButton:
		for(int i = 0; i < eMouseButton_LastEnum; ++i)
			if(pInput->GetMouse()->ButtonIsDown(eMouseButton(i))) return 1;
		return 0;
	case eInVal_MouseAbsX: return pInput->GetMouse()->GetAbsPosition().x;
	case eInVal_MouseAbsY: return pInput->GetMouse()->GetAbsPosition().y;
	case eInVal_MouseRelX: return MouseRelThisUpdate(pInput).x;
	case eInVal_MouseRelY: return MouseRelThisUpdate(pInput).y;
	case eInVal_ScreenW: return gpBase->mpEngine->GetGraphics()->GetLowLevel()->GetScreenSizeInt().x;
	case eInVal_ScreenH: return gpBase->mpEngine->GetGraphics()->GetLowLevel()->GetScreenSizeFloat().y;
	case eInVal_GameTime: return gpBase->mpEngine->GetGameTime();
	case eInVal_PadPresent: return gpPad != NULL;
	case eInVal_PadButton: return gpPad->ButtonIsDown((eGamepadButton)alIdx);
	case eInVal_PadAxis: return gpPad->GetAxisValue((eGamepadAxis)alIdx);
	case eInVal_PadDead: return gpPad->GetAxisDeadZoneRadiusValue();
	case eInVal_FrameTime: return gpBase->mpEngine->GetFrameTime();
	case eInVal_StepSize: return gpBase->mpEngine->GetStepSize();
	}
	return 0;
}

//-----------------------------------------------------------------------

bool OhplInQ(int alQ)
{
	switch(alQ)
	{
	case eInQ_DebugMenu: return gpBase->mpConfigHandler->mbLoadDebugMenu;
	case eInQ_PTest: return gpBase->mbPTestActivated;
	case eInQ_PlayerDead: return gpBase->mpPlayer->IsDead();
	case eInQ_PlayerActive: return gpBase->mpPlayer->IsActive();
	case eInQ_AllowMenus: return gpBase->mpPlayer->GetCurrentStateData()->AllowPlayerMenus();
	case eInQ_InvDisabled: return gpBase->mpInventory->GetDisabled();
	case eInQ_MsgPause: return gpBase->mpMessageHandler->IsPauseMessageActive();
	case eInQ_EffectPaused: return gpBase->mpEffectHandler->GetPlayerIsPaused();
	case eInQ_InvMsg: return gpBase->mpInventory->GetMessageActive();
	case eInQ_DemoEnd: return gpBase->mpDemoEnd != NULL;
	case eInQ_QuickSave: return gpBase->mpDebugHandler->GetAllowQuickSave();
	case eInQ_FastForward: return gpBase->mpDebugHandler->GetFastForward();
	case eInQ_Crosshair: return gpBase->mpPlayer->GetShowCrosshair();
	case eInQ_PreContinue: return gpBase->mpPreMenu->IsContinueButtonVisible();
	case eInQ_KeyPop:
		{
			cInput *pInput = gpBase->mpEngine->GetInput();
			if(pInput->GetKeyboard()->KeyIsPressed() == false) return false;
			gpBase->mpEngine->GetGui()->SendKeyPress(pInput->GetKeyboard()->GetKey());
			return true;
		}
	case eInQ_PadSetup:
		gpPad = gpBase->mpEngine->GetInput()->GetGamepad(0);
		if(gpPad) gpPad->SetAxisDeadZoneRadiusValue(0.15f);
		return gpPad != NULL;
	}
	return false;
}

//-----------------------------------------------------------------------

static cGuiSet *MenuSet(int alSet)
{
	switch(alSet)
	{
	case 0: return gpBase->mpInventory->GetSet();
	case 1: return gpBase->mpPreMenu->GetSet();
	case 2: return gpBase->mpMainMenu->GetSet();
	}
	return gpBase->mpJournal->GetSet();
}

void OhplInFx(int alOp, int alA, int alB, float afF)
{
	cEngine *pEngine = gpBase->mpEngine;
	cGui *pGui = pEngine->GetGui();
	cInput *pInput = pEngine->GetInput();
	cLuxPlayer *pPlayer = gpBase->mpPlayer;
	switch(alOp)
	{
	case eInFx_RenderLog: gpBase->mpMapHandler->GetViewport()->GetRenderSettings()->mbLog = alA != 0; break;
	case eInFx_GuiMouse: pGui->SendMousePos(pInput->GetMouse()->GetAbsPosition(), pInput->GetMouse()->GetRelPosition()); break;
	case eInFx_PreMenuButton: gpBase->mpPreMenu->ButtonPressed(); break;
	case eInFx_PadDrain:
		while(gpPad->HasInputUpdates()) pGui->SendGamepadInput(gpPad->GetInputUpdate());
		break;
	case eInFx_DebugWindow: gpBase->mpDebugHandler->SetDebugWindowActive(alA != 0); break;
	case eInFx_DebugReload: gpBase->mpDebugHandler->QuickReloadMap(); break;
	case eInFx_FastForward: gpBase->mpDebugHandler->SetFastForward(alA != 0); break;
	case eInFx_AutoSave: gpBase->mpSaveHandler->AutoSave(); break;
	case eInFx_AutoLoad: gpBase->mpSaveHandler->AutoLoad(false); break;
	case eInFx_Container: pEngine->GetUpdater()->SetContainer(alA == 0 ? "MainMenu" : (alA == 1 ? "Inventory" : "Journal")); break;
	case eInFx_Crosshair: pPlayer->SetShowCrosshair(alA != 0); break;
	case eInFx_DeathPress: pPlayer->GetHelperDeath()->OnPressButton(); break;
	case eInFx_JournalForce: gpBase->mpJournal->SetForceInstantExit(true); break;
	case eInFx_JournalQuestLog: gpBase->mpJournal->ChangeState(eLuxJournalState_QuestLog); break;
	case eInFx_JournalRecent: gpBase->mpJournal->OpenLastReadText(); break;
	case eInFx_JournalExit: gpBase->mpJournal->ExitPressed(alA != 0); break;
	case eInFx_PlMove: pPlayer->Move((eCharDir)alA, (float)alB); break;
	case eInFx_PlLeanSet: pPlayer->SetLean(afF); break;
	case eInFx_PlLeanAdd: pPlayer->AddLean(afF); break;
	case eInFx_PlScroll: pPlayer->Scroll(afF); break;
	case eInFx_PlAction: pPlayer->DoAction((eLuxPlayerAction)alA, alB != 0); break;
	case eInFx_PlRun: pPlayer->Run(alA != 0); break;
	case eInFx_PlJump: pPlayer->Jump(alA != 0); break;
	case eInFx_PlCrouch: pPlayer->Crouch(alA != 0); break;
	case eInFx_PlHolster:
		pPlayer->GiveSanityDamage(10);
		pPlayer->LowerSanity(3, true);
		pPlayer->GiveDamage(10, 10, eLuxDamageType_BloodSplat, true, true);
		break;
	case eInFx_PlYaw: pPlayer->AddYaw(afF); break;
	case eInFx_PlPitch: pPlayer->AddPitch(afF); break;
	case eInFx_PlStop: pPlayer->GetCharacterBody()->StopMovement(); break;
	case eInFx_MsgAction: gpBase->mpMessageHandler->DoAction((eLuxPlayerAction)alA, alB != 0); break;
	case eInFx_EffectAction: gpBase->mpEffectHandler->DoAction((eLuxPlayerAction)alA, alB != 0); break;
	case eInFx_MenuMouse:
		MenuSet(alA)->SetMouseMovementEnabled(true);
		MenuSet(alA)->SetDrawMouse(true);
		if(alA == 0) MenuSet(0)->SetDrawFocus(false);
		break;
	case eInFx_HideMouseUis:
		gpBase->mpInventory->GetSet()->SetDrawMouse(false);
		gpBase->mpInventory->GetSet()->SetMouseMovementEnabled(false);
		gpBase->mpInventory->GetSet()->SetDrawFocus(true);
		for(int i : { 2, 3, 1 })
		{
			MenuSet(i)->SetMouseMovementEnabled(false);
			MenuSet(i)->SetDrawMouse(false);
		}
		break;
	case eInFx_InvExit: gpBase->mpInventory->ExitPressed(); break;
	case eInFx_InvJournal: gpBase->mpInventory->OpenJournal(); break;
	case eInFx_MainMenuExit: gpBase->mpMainMenu->ExitPressed(); break;
	case eInFx_CreditsExit: gpBase->mpCredits->ExitPressed(); break;
	case eInFx_DemoEndExit: gpBase->mpDemoEnd->Exit(false); break;
	case eInFx_LoadScreenExit: gpBase->mpLoadScreenHandler->ExitPressed(); break;
	case eInFx_ResetActions: pInput->ResetActionsToCurrentState(); break;
	}
}

//-----------------------------------------------------------------------

tString OhplInShotExt()
{
	return gpBase->mpConfigHandler->ScreenShotExt();
}

void OhplInShotSave(const tWString &asPath)
{
	cEngine *pEngine = gpBase->mpEngine;
	cBitmap *pBmp = pEngine->GetGraphics()->GetLowLevel()->CopyFrameBufferToBitmap();
	pEngine->GetResources()->GetBitmapLoaderHandler()->SaveBitmap(pBmp, asPath, 0);
	hplDelete(pBmp);
}

bool OhplInInputName(const tString &asAction, tWString &asOut)
{
	cAction *pAction = gpBase->mpEngine->GetInput()->GetAction(asAction);
	if(pAction == NULL) return false;
	asOut = cString::To16Char(pAction->GetSubAction(0)->GetInputName());
	return true;
}

//-----------------------------------------------------------------------

enum { eInOp_Trig = 160, eInOp_Val, eInOp_Q, eInOp_Fx, eInOp_ShotDir, eInOp_ShotExt, eInOp_FileExists, eInOp_ShotSave,
	eInOp_GameInt, eInOp_GameFloat, eInOp_LogCfg };

static bool gbLogCfg = false;

static void ActionCall(uint32_t alOp, const OhplGa9Arg *a, OhplGa9Ret *r)
{
	cInput *pInput = gpBase->mpEngine->GetInput();
	switch(alOp)
	{
	case eOhplGa9Op_ActionCreate: pInput->CreateAction(OhplGa9GetS(a[0]), (int)a[1].i); break;
	case eOhplGa9Op_ActionClear: pInput->GetAction((int)a[0].i)->ClearSubActions(); break;
	case eOhplGa9Op_ActionAdd:
		{
			cAction *pAction = pInput->GetAction((int)a[0].i);
			int lA = (int)a[2].i, lB = (int)a[3].i;
			switch(a[1].i)
			{
			case 0: pAction->AddKey((eKey)lA); break;
			case 1: pAction->AddMouseButton((eMouseButton)lA); break;
			case 2: pAction->AddGamepadButton(0, (eGamepadButton)lA); break;
			case 3: pAction->AddGamepadHat(0, (eGamepadHat)lA, (eGamepadHatState)lB); break;
			case 4: pAction->AddGamepadAxis(0, (eGamepadAxis)lA, (eGamepadAxisRange)lB, 0.25f); break;
			}
		}
		break;
	case eOhplGa9Op_ActionCount: r->i = pInput->GetAction((int)a[0].i)->GetSubActionNum(); break;
	case eOhplGa9Op_ActionType: OhplGa9RetS(r, pInput->GetAction((int)a[0].i)->GetSubAction((size_t)a[1].i)->GetInputType()); break;
	case eOhplGa9Op_ActionInput: OhplGa9RetS(r, pInput->GetAction((int)a[0].i)->GetSubAction((size_t)a[1].i)->GetInputName()); break;
	}
}

void OhplInHostCall(void *apCtx, uint32_t alOp, const OhplGa9Arg *a, size_t alNum, OhplGa9Ret *r)
{
	if(alOp < eInOp_Trig)
	{
		if(gbLogCfg) OhplA12bLogCall("input", alOp, a, alNum);
		if(alOp >= eOhplGa9Op_ActionCreate) ActionCall(alOp, a, r);
		else if(alOp >= eOhplGa9Op_Cfg2) OhplGa9CfgCall(gpBase->mpUserKeyConfig, alOp - eOhplGa9Op_Cfg2, a, r);
		else OhplGa9CfgCall(gpBase->mpUserConfig, alOp, a, r);
		return;
	}
	if(alOp >= 200)
	{
		OhplDbgHostCall(alOp, a, r);
		return;
	}
	switch(alOp)
	{
	case eInOp_Trig: r->i = OhplInTrig((int)a[0].i, (int)a[1].i); break;
	case eInOp_Val: r->d = OhplInVal((int)a[0].i, (int)a[1].i); break;
	case eInOp_Q: r->i = OhplInQ((int)a[0].i); break;
	case eInOp_Fx: OhplInFx((int)a[0].i, (int)a[1].i, (int)a[2].i, a[3].f); break;
	case eInOp_ShotExt: OhplGa9RetS(r, OhplInShotExt()); break;
	case eInOp_ShotSave: OhplInShotSave(OhplGa9GetW(a[0])); break;
	case eInOp_GameInt: r->i = gpBase->mpGameCfg->GetInt(OhplGa9GetS(a[0]), OhplGa9GetS(a[1]), (int)a[2].i); break;
	case eInOp_GameFloat: r->f = gpBase->mpGameCfg->GetFloat(OhplGa9GetS(a[0]), OhplGa9GetS(a[1]), a[2].f); break;
	case eInOp_LogCfg: gbLogCfg = a[0].i != 0; break;
	}
}

//-----------------------------------------------------------------------

static const eLuxInputState gvStates[] = { eLuxInputState_Game, eLuxInputState_MainMenu, eLuxInputState_Inventory, eLuxInputState_Journal,
	eLuxInputState_Debug, eLuxInputState_PreMenu, eLuxInputState_Credits, eLuxInputState_DemoEnd, eLuxInputState_LoadScreen };

static bool gbDone = false;

void OhplInDumpTick()
{
	if(ohpl_in_dump_enabled() == false || gbDone) return;
	static int lFrame = 0;
	if(gpBase->mpMapHandler == NULL || gpBase->mpMapHandler->GetCurrentMap() == NULL) { lFrame = 0; return; }
	if(++lFrame < 10) return;
	gbDone = true;
	cLuxInputHandler *pH = gpBase->mpInputHandler;
	OhplInLog("map %s", gpBase->mpMapHandler->GetCurrentMap()->GetName().c_str());

	ohpl_in_set_scripted(true);
	uint32_t lSeq = 0;
	for(size_t s = 0; s < sizeof(gvStates) / sizeof(gvStates[0]); ++s)
	{
		ohpl_in_script_step(++lSeq, false);
		OhplInLog("s begin %d", (int)gvStates[s]);
		pH->ChangeState(gvStates[s]);
		OhplInLog("s state %d", (int)pH->GetState());
		int lSteps = gvStates[s] == eLuxInputState_Game ? 1800 : 200;
		for(int i = 0; i < lSteps; ++i)
		{
			ohpl_in_script_step(++lSeq, true);
			pH->Update(1.0f / 60.0f);
			OhplInLog("s state %d", (int)pH->GetState());
			pH->OnPostRender(0.016f);
		}
		OhplInLog("s smooth %.9g", pH->GetSmoothMousePos(cVector2f(1, 2)).x);
	}
	ohpl_in_script_step(++lSeq, false);
	pH->ChangeState(eLuxInputState_Game);
	OhplInLog("s end");
	ohpl_in_set_scripted(false);

	const char *vNames[] = { "Forward", "Jump", "NoSuchAction" };
	for(int i = 0; i < 3; ++i)
	{
		tWString sName = pH->GetInputName(vNames[i]);
		OhplInLog("s name %s %s", vNames[i], cString::To8Char(sName).c_str());
	}
	OhplInLog("done");
}
