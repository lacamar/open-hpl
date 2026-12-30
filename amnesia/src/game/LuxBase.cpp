/*
 * Copyright © 2009-2020 Frictional Games
 * 
 * This file is part of Amnesia: The Dark Descent.
 * 
 * Amnesia: The Dark Descent is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version. 

 * Amnesia: The Dark Descent is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 * 
 * You should have received a copy of the GNU General Public License
 * along with Amnesia: The Dark Descent.  If not, see <https://www.gnu.org/licenses/>.
 */

#include "LuxBase.h"
#include "graphics/RendererDeferred.h"
#include "graphics/Graphics.h"
#include "graphics/GraphicsTypes.h"
#include "graphics/Texture.h"

#include <vector>
#include <limits>
#include <cmath>

#include "RustLuxBase.h"
#include "LuxA13bDump.h"
#include "LuxInputHandler.h"

#include "LuxMapHandler.h"
#include "LuxMapHelper.h"
#include "LuxMap.h"

#include "LuxDebugHandler.h"
#include "LuxSaveHandler.h"
#include "LuxScriptHandler.h"
#include "LuxHelpFuncs.h"
#include "LuxEffectRenderer.h"
#include "LuxMusicHandler.h"
#include "LuxMessageHandler.h"
#include "LuxEffectHandler.h"
#include "LuxJournal.h"
#include "LuxCompletionCountHandler.h"
#include "LuxGlobalDataHandler.h"
#include "LuxHintHandler.h"
#include "LuxConfigHandler.h"
#include "LuxPostEffects.h"
#include "LuxInsanityHandler.h"
#include "LuxProgressLogHandler.h"
#include "LuxLoadScreenHandler.h"

#include "LuxInventory.h"

#include "LuxCredits.h"

#include "LuxDemoEnd.h"

#include "LuxPreMenu.h"

#include "LuxMainMenu.h"

#include "LuxPlayer.h"

#include "system/HeadlessControl.h"
#include "system/EngineDiagnostics.h"

#include "LuxStaticProp.h"

#include "LuxProp_Object.h"
#include "LuxProp_NPC.h"

#include "LuxCritter_Bug.h"
#include "LuxCritter_Spider.h"

#include "LuxAreaNodes.h"
#include "LuxArea.h"

#include "LuxEnemy.h"

#include "LuxCommentaryIcon.h"
#include "LuxAchievementHandler.h"



//////////////////////////////////////////////////////////////////////////
// GLOBAL FUNCTIONS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

#define kCurrentVersion_Main 1
#define kCurrentVersion_Minor 4

//-----------------------------------------------------------------------

extern tString gsSerialKey;

//-----------------------------------------------------------------------

eLuxAxis StringToAxis(const tString &asAxis)
{
	bool bOk = false;
	int lAxis = ohpl_ga9_axis_from_name((const unsigned char*)asAxis.data(), asAxis.size(), &bOk);

	if(bOk == false) Error("Axis '%s' does not exist!\n", asAxis.c_str());

	return (eLuxAxis)lAxis;
}

//-----------------------------------------------------------------------

void LuxCalcGuiSetOffset(const cVector2f &avVirtualSizeIn, const cVector2f& avScreenSize, cVector2f& avOutSize, cVector2f & avOutOffset)
{
	float vOut[4];
	ohpl_ga9_calc_gui_set_offset(avVirtualSizeIn.x, avVirtualSizeIn.y, avScreenSize.x, avScreenSize.y, vOut);

	avOutSize.x = vOut[0];
	avOutSize.y = vOut[1];
	avOutOffset.x = vOut[2];
	avOutOffset.y = vOut[3];
}

void LuxCalcGuiSetScreenOffset(const cVector2f &avVirtualSizeIn, cVector2f& avOutSize, cVector2f & avOutOffset)
{
	LuxCalcGuiSetOffset(avVirtualSizeIn, gpBase->mpEngine->GetGraphics()->GetLowLevel()->GetScreenSizeFloat(), avOutSize, avOutOffset);
}

//-----------------------------------------------------------------------

void ProgLog(eLuxProgressLogLevel aLevel, const tString& asMessage)
{
	gpBase->mpProgressLogHandler->AddLog(aLevel, asMessage);
}

//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// CUSTOM STORY SETTINGS CONSTRUCTORS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

cLuxCustomStorySettings::cLuxCustomStorySettings()
{
}

cLuxCustomStorySettings::cLuxCustomStorySettings(cLuxCustomStorySettings* apStory)
{
	msStoryRootFolder = apStory->msStoryRootFolder;

	msName = apStory->msName;
	msAuthor = apStory->msAuthor;

	msDefaultExtraLanguage = apStory->msDefaultExtraLanguage;
	msExtraLangFilePrefix = apStory->msExtraLangFilePrefix;
	
	msMapsFolder = apStory->msMapsFolder;
	msStartMap = apStory->msStartMap;
	msStartPos = apStory->msStartPos;
}

cLuxCustomStorySettings::~cLuxCustomStorySettings()
{
}

//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// CUSTOM STORY SETTINGS PUBLIC METHODS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

bool cLuxCustomStorySettings::CreateFromPath(const tWString& asPath)
{
	/////////////////////////////////////////////////////////////////
	// We must make sure this is a valid custom story:
	//	- first checking if its a valid path,
	//	- then checking the custom_story_settings.cfg file
	//	- then checking if the data in the cfg file at least exists
	if(cPlatform::FolderExists(asPath)==false)
		return false;

	tString sErrorMsg;

	tWString sFile = cString::AddSlashAtEndW(asPath) + _W("custom_story_settings.cfg");
	bool bValid = false;

	cConfigFile* pCustomStoryCfg = hplNew(cConfigFile,(sFile));
	bValid = pCustomStoryCfg->Load();
	if(bValid)
	{
		msStoryRootFolder = cString::AddSlashAtEndW(asPath);

		auto call = [&](uint32_t op, const OhplGa9Arg *a, size_t, OhplGa9Ret *r)
		{
			if(op == eOhplGa9Op_FileExistsW) r->i = cPlatform::FileExists(OhplGa9GetW(a[0]));
			else OhplGa9CfgCall(pCustomStoryCfg, op, a, r);
		};
		auto emit = [&](uint32_t tag, const void *p, size_t n)
		{
			switch(tag)
			{
			case eOhplGa9Tag_StoryMapsFolder: msMapsFolder = OhplGa9EmitS(p, n); break;
			case eOhplGa9Tag_StoryStartMap: msStartMap = OhplGa9EmitS(p, n); break;
			case eOhplGa9Tag_StoryStartPos: msStartPos = OhplGa9EmitS(p, n); break;
			case eOhplGa9Tag_StoryName: msName = OhplGa9EmitW(p, n); break;
			case eOhplGa9Tag_StoryAuthor: msAuthor = OhplGa9EmitW(p, n); break;
			case eOhplGa9Tag_StoryImgFile: msImgFile = OhplGa9EmitS(p, n); break;
			case eOhplGa9Tag_StoryExtraPrefix: msExtraLangFilePrefix = OhplGa9EmitS(p, n); break;
			case eOhplGa9Tag_StoryDefaultExtra: msDefaultExtraLanguage = OhplGa9EmitS(p, n); break;
			case eOhplGa9Tag_StoryError: sErrorMsg = OhplGa9EmitS(p, n); break;
			}
		};
		tString sDefaultLang = LuxAppS(eOhplLuxText_DefaultGameLanguage);
		bValid = ohpl_ga9_custom_story(&call, OhplGa9CallOf<decltype(call)>::Fn(),
										(const uint32_t*)msStoryRootFolder.data(), msStoryRootFolder.size(),
										(const unsigned char*)sDefaultLang.data(), sDefaultLang.size(),
										OhplGa9EmitOf<decltype(emit)>::Fn(), &emit);

		if(msName==_W(""))
			msName = kTranslate("CustomStory", "NoName");
		if(msAuthor==_W(""))
			msAuthor = kTranslate("CustomStory", "NoAuthor");
	}
	else
	{
		sErrorMsg = "could not find custom_story_settings.cfg file or it was invalid";
	}

	if(bValid==false)
		Log("Error creating custom story from path \"%ls\" : %s.\n", asPath.c_str(), sErrorMsg.c_str());

	hplDelete(pCustomStoryCfg);

	return bValid;
}

//-----------------------------------------------------------------------

void cLuxCustomStorySettings::SetActive()
{
	cLuxCustomStorySettings* pStory = hplNew(cLuxCustomStorySettings,(this));
	
	gpBase->SetCustomStory(pStory);
}

//-----------------------------------------------------------------------

bool cLuxCustomStorySettings::StartGame()
{
	gpBase->mpMainMenu->SetWindowActive(eLuxMainMenuWindow_LastEnum);

	gpBase->mpInputHandler->ChangeState(eLuxInputState_Game);

	gpBase->mpEngine->GetUpdater()->SetContainer("Default");
	gpBase->mpEngine->GetUpdater()->BroadcastMessageToAll(eUpdateableMessage_Reset);

	gpBase->mpProgressLogHandler->CreateAndResetLogFile();

	return gpBase->StartGame(msStartMap, msMapsFolder, msStartPos);
}


//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// PTEST FUNCTIONS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

static inline unsigned int GetFileCRC(const tString& asFilePath, unsigned int alKey)
{
	cBinaryBuffer buff;
	if(buff.Load(cString::To16Char(asFilePath))==false) return 0;

	return buff.GetCRC(alKey, 0);
}

static inline unsigned int GetFileCRC(const tWString& asFilePath, unsigned int alKey)
{
	cBinaryBuffer buff;
	if(buff.Load(asFilePath)==false) return 0;

	return buff.GetCRC(alKey, 0);
}

//-----------------------------------------------------------------------

//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// CONSTRUCTORS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

static void cLuxBase_BootCall(void *ctx, uint32_t op, const OhplGa9Arg *a, size_t, OhplGa9Ret *r)
{
	if(op >= eOhplGa13bOp_CfgValue) OhplGa9CfgCall((cConfigFile*)ctx, op - eOhplGa13bOp_CfgValue, a, r);
	else gpBase->BootCall(op, a, r);
}

cLuxBase::cLuxBase()
{
	///////////////////////////////
	// Init pointers
	mpEngine = NULL;

	mpMainConfig = NULL;
	mpUserConfig = NULL;
	mpUserKeyConfig = NULL;

	mpCustomStory = NULL;

	mpMenuCfg = NULL;
	mpGameCfg = NULL;
	mpDemoCfg = NULL;

	mpCurrentMapLoading = NULL;


	///////////////////////////////
	// Init string

	msCurrentLanguage = "";

	///////////////////////////////
	// Init variables
	mbPTestActivated = false;

	///////////////////////////////
	// HARDMODE
	mbHardMode = false;

	ohpl_lux_boot_host(cLuxBase_BootCall);
}

//-----------------------------------------------------------------------

cLuxBase::~cLuxBase()
{
	ExitEngine();

	if(mpCustomStory)
		hplDelete(mpCustomStory);
	ohpl_lux_boot_host(NULL);
}

//-----------------------------------------------------------------------


static void cLuxBase_HeadlessCall(void *, uint32_t op, const OhplGa9Arg *a, size_t, OhplGa9Ret *r)
{
	cLuxBase *pBase = gpBase;
	static iCharacterBody *pBody = NULL;
	static cVector3f vPos, vVel;
	std::vector<float> vPixels;
	static iTexture *pTex = NULL;

	{
		switch(op)
		{

		case eOhplGa9Op_MapLoaded: r->i = pBase->mpMapHandler->MapIsLoaded(); break;
		case eOhplGa9Op_RunScript: pBase->mpMapHandler->GetCurrentMap()->RunScript(OhplGa9GetS(a[0])); break;
		case eOhplGa9Op_SetGBuffer: cRendererDeferred::SetDebugRenderFrameBuffers(a[0].i != 0); break;
		case eOhplGa9Op_Deferred:
			{
				iRenderer *pRenderer = pBase->mpEngine->GetGraphics()->GetRenderer(eRenderer_Main);
				r->i = static_cast<cRendererDeferred*>(pRenderer) != NULL;
			}
			break;
		case eOhplGa9Op_GBufferSize:
			{
				iRenderer *pRenderer = pBase->mpEngine->GetGraphics()->GetRenderer(eRenderer_Main);
				pTex = static_cast<cRendererDeferred*>(pRenderer)->GetDebugGBufferTexture((int)a[0].i);
				r->f = pTex != NULL ? 1.0f : 0.0f;
				if(pTex) r->i = (int64_t)(uint32_t)pTex->GetWidth() | ((int64_t)pTex->GetHeight() << 32);
			}
			break;
		case eOhplGa9Op_GBufferPixels:
			r->i = pTex && pTex->GetRawPixelsRGBAFloat(vPixels);
			if(r->i) ohpl_ga9_ret_bytes(r, (const unsigned char*)vPixels.data(), vPixels.size() * sizeof(float));
			break;
		case eOhplGa9Op_MapName: OhplGa9RetS(r, pBase->mpMapHandler->GetCurrentMap()->GetName()); break;
		case eOhplGa9Op_MapFile: OhplGa9RetS(r, pBase->mpMapHandler->GetCurrentMap()->GetFileName()); break;
		case eOhplGa9Op_Body:
			// character body exists only while a map is loaded
			pBody = pBase->mpPlayer ? pBase->mpPlayer->GetCharacterBody() : NULL;
			r->i = pBody != NULL;
			if(pBody)
			{
				vPos = pBody->GetFeetPosition();
				vVel = pBody->GetVelocity(pBase->mpEngine->GetStepSize());
			}
			break;
		case eOhplGa9Op_BodyValue:
			switch(a[0].i)
			{
			case 0: r->f = vPos.x; break;
			case 1: r->f = vPos.y; break;
			case 2: r->f = vPos.z; break;
			case 3: r->f = vVel.x; break;
			case 4: r->f = vVel.y; break;
			case 5: r->f = vVel.z; break;
			case 6: r->f = pBase->mpPlayer->GetHealth(); break;
			case 7: r->f = pBase->mpPlayer->GetSanity(); break;
			}
			break;
		case eOhplGa9Op_Fps: r->f = pBase->mpEngine->GetFPS(); break;
		case eOhplGa9Op_Camera: r->i = pBase->mpPlayer != NULL && pBase->mpPlayer->GetCamera() != NULL; break;
		case eOhplGa9Op_CameraValue:
			{
				cCamera *pCam = pBase->mpPlayer->GetCamera();
				const float vValues[] = { pCam->GetPosition().x, pCam->GetPosition().y, pCam->GetPosition().z, pCam->GetPitch(), pCam->GetYaw() };
				r->f = vValues[a[0].i];
			}
			break;
		case eOhplGa9Op_Occlusion: r->i = pBase->mpMapHandler->GetViewport()->GetRenderSettings()->mbUseOcclusionCulling; break;
		case eOhplGa9Op_SetOcclusion: pBase->mpMapHandler->GetViewport()->GetRenderSettings()->mbUseOcclusionCulling = a[0].i != 0; break;
		case eOhplGa9Op_GpuTiming: cEngineDiagnostics::mbGpuTiming = a[0].i != 0; break;
		case eOhplGa9Op_RenderJson: OhplGa9RetS(r, cEngineDiagnostics::GetRenderStatsJson(pBase->mpMapHandler->GetViewport(), pBase->mpEngine->GetGraphics())); break;
		case eOhplGa9Op_SaveGame: pBase->mpSaveHandler->SaveGameToFile(cString::To16Char(OhplGa9GetS(a[0])), false); break;
		case eOhplGa9Op_FileExists: r->i = cPlatform::FileExists(cString::To16Char(OhplGa9GetS(a[0]))); break;
		case eOhplGa9Op_LoadGame: pBase->mpSaveHandler->LoadGameFromFile(cString::To16Char(OhplGa9GetS(a[0]))); break;
		case eOhplGa9Op_Player: r->i = pBase->mpPlayer != NULL; break;
		case eOhplGa9Op_Teleport:
			pBody = pBase->mpPlayer->GetCharacterBody();
			if(pBody)
			{
				pBody->SetFeetPosition(cVector3f(a[0].f, a[1].f, a[2].f));
				pBody->StopMovement();
			}
			break;
		case eOhplGa9Op_HaveUserCfg: r->i = pBase->mpUserConfig != NULL; break;
		case eOhplGa9Op_DefaultProfile:
			// headless start skips PreMenu profile setup
			pBase->CreateProfile(LuxAppW(eOhplLuxText_DefaultProfile));
			pBase->SetProfile(LuxAppW(eOhplLuxText_DefaultProfile));
			break;
		case eOhplGa9Op_InitUserCfg: r->i = ohpl_lux_init_user_config(); break;
		case eOhplGa9Op_EnterGame:
			// input is dropped unless input/updater state is Game/Default
			pBase->mpInputHandler->ChangeState(eLuxInputState_Game);
			pBase->mpEngine->GetUpdater()->SetContainer("Default");
			break;
		case eOhplGa9Op_StartGame: r->i = pBase->StartGame(OhplGa9GetS(a[0]), "", OhplGa9GetS(a[1])); break;
		}
	}
}


//////////////////////////////////////////////////////////////////////////
// PUBLIC METHODS
//////////////////////////////////////////////////////////////////////////

//-----------------------------------------------------------------------

void cLuxBase::BootCall(uint32_t op, const OhplGa9Arg *a, OhplGa9Ret *r)
{
	{
		switch(op)
		{
		case eOhplGa13bOp_InitBegin: OhplA13bLog("init begin"); break;
		case eOhplGa13bOp_StepParse:
			OhplA13bLog("step ParseCommandLine");
			if(a[0].i) mbPTestActivated = true;
			if(a[1].i) mbHardMode = true;
			r->i = 0;
#ifdef USERDIR_RESOURCES
			r->i |= eOhplLuxBuild_UserResources;
#endif
#ifdef LUX_DEMO_VERSION
			r->i |= eOhplLuxBuild_Demo;
#endif
#ifdef SKIP_PTEST_TESTS
			r->i |= eOhplLuxBuild_KeepPTestConfig;
#endif
			break;
		case eOhplGa13bOp_CfgNew: r->i = (int64_t)(intptr_t)hplNew(cConfigFile, (OhplGa9GetW(a[0]), OhplGa9GetW(a[1]))); break;
		case eOhplGa13bOp_CfgLoad: r->i = ((cConfigFile*)a[0].i)->Load(); break;
		case eOhplGa13bOp_CfgSave: ((cConfigFile*)a[0].i)->Save(); break;
		case eOhplGa13bOp_CfgLocation: ((cConfigFile*)a[0].i)->SetFileLocation(OhplGa9GetW(a[1])); break;
		case eOhplGa13bOp_CfgDelete: hplDelete((cConfigFile*)a[0].i); break;
		case eOhplGa13bOp_CfgStore:
		{
			cConfigFile **vSlots[] = {&mpMainConfig, &mpUserConfig, &mpUserKeyConfig, &mpGameCfg, &mpMenuCfg, &mpDemoCfg};
			*vSlots[a[0].i] = (cConfigFile*)a[1].i;
			break;
		}
		case eOhplGa13bOp_ConfigHandlerLoad:
			mpConfigHandler = hplNew(cLuxConfigHandler,());
			mpConfigHandler->LoadMainConfig();
			break;
		case eOhplGa13bOp_ConfigHandlerPTest:
			mpConfigHandler->mbLoadDebugMenu = false;
			mpConfigHandler->SetLangFile(OhplGa9GetS(a[0]));
			break;
		case eOhplGa13bOp_ConfigHandlerSave: mpConfigHandler->SaveMainConfig(); break;
		case eOhplGa13bOp_ConfigHandlerDelete: hplDelete(mpConfigHandler); break;
		case eOhplGa13bOp_SetUpdateLogActive: SetUpdateLogActive(a[0].i != 0); break;
		case eOhplGa13bOp_UpdateLogActive: r->i = GetUpdateLogActive(); break;
		case eOhplGa13bOp_FileBrowser:
			iFileBrowser::msGameDir = cPlatform::GetWorkingDir();
			iFileBrowser::msPersonalDir = OhplGa9GetW(a[0]);
			break;
		case eOhplGa13bOp_LogFiles:
			SetLogFile(OhplGa9GetW(a[0]));
			SetUpdateLogFile(OhplGa9GetW(a[1]));
			break;
		case eOhplGa13bOp_GraphicsCaps: r->i = mpEngine->GetGraphics()->GetLowLevel()->GetCaps((eGraphicCaps)a[0].i); break;
		case eOhplGa13bOp_Warn: cPlatform::CreateMessageBox(eMsgBoxType_Warning, _W("Warning"), _W("%ls"), OhplGa9GetW(a[0]).c_str()); break;
		case eOhplGa13bOp_Dump: OhplA13bLog("%s", OhplGa9GetS(a[0]).c_str()); break;
		case eOhplGa13bOp_LogVersion: Log("Version %d.%d \n",kCurrentVersion_Main, kCurrentVersion_Minor); break;
		case eOhplGa13bOp_Serial:
			r->i = true;
			#ifdef COPY_PROTECTION_ENABLED
			{
				eSerialInputReturnState serialState = AskForSerial();
				while(serialState!=eSerialInputReturnState_Validated)
				{
					if(serialState==eSerialInputReturnState_WrongKey)
					{
						cPlatform::CreateMessageBox(_W("Error!"),_W("Invalid Serial!\n"));
					}
					else
					{
						r->i = false;
						break;
					}

					serialState = AskForSerial();
				}

				if(r->i)
				{
					int lCRCKey = 1337;
					cCRC serialCRC(lCRCKey);
					for(size_t i=0; i<gsSerialKey.size(); ++i)
						serialCRC.PutByte(gsSerialKey[i]);
					Log(" - s%X-%X", (int)serialCRC.Done(), lCRCKey);
				}
			}
			#endif
			break;
		case eOhplGa13bOp_LogNewline: Log("\n"); break;
		case eOhplGa13bOp_StepEngine:
			OhplA13bLog("step InitEngine");
			r->i = InitEngine();
			break;
		case eOhplGa13bOp_StepGame:
			OhplA13bLog("step InitGame");
			r->i = InitGame();
			break;
		case eOhplGa13bOp_Headless:
			if(mpEngine->GetHeadlessControl())
			{
				OhplA13bLog("headless handlers run_script set_debug_gbuffer read_gbuffer_stats state render_stats teleport save_game load_game start_map");
				ohpl_ga9_headless_register(cLuxBase_HeadlessCall, false);
			}
			break;
		case eOhplGa13bOp_Flags:
			r->i = (mpDebugHandler->GetDebugWindowActive() ? eOhplGa13bFlag_DebugWindow : 0) |
					(mpConfigHandler->mbFullscreen ? eOhplGa13bFlag_Fullscreen : 0);
			break;
		case eOhplGa13bOp_StartPre:
			OhplA13bLog("startmode 0");
			mpEngine->GetUpdater()->SetContainer("PreMenu");
			break;
		case eOhplGa13bOp_StartMenu:
			OhplA13bLog("startmode 1");
			mpLoadScreenHandler->DrawMenuScreen();
			mpEngine->GetUpdater()->SetContainer("MainMenu");
			break;
		case eOhplGa13bOp_StartDirect:
			OhplA13bLog("startmode 2");
			CreateProfile(LuxAppW(eOhplLuxText_DefaultProfile));
			SetProfile(LuxAppW(eOhplLuxText_DefaultProfile));
			break;
		case eOhplGa13bOp_LockInput: mpEngine->GetInput()->GetLowLevel()->LockInput(true); break;
		case eOhplGa13bOp_RelativeMouse: mpEngine->GetInput()->GetLowLevel()->RelativeMouse(true); break;
		case eOhplGa13bOp_StartGame: StartGame("","", ""); break;
		case eOhplGa13bOp_InitOver:
			OhplA13bLog("step InitOver");
			InitOver();
			break;
		case eOhplGa13bOp_ExitGame:
			OhplA13bLog("step ExitGame");
			Log(" Deleting game modules.\n");
			break;
		case eOhplGa13bOp_ModuleCount: r->i = (int64_t)mvModules.size(); break;
		case eOhplGa13bOp_DeleteModule:
			Log("   '%s'\n", mvModules[a[0].i]->GetName().c_str());
			OhplA13bLog("delete module %s", mvModules[a[0].i]->GetName().c_str());
			hplDelete( mvModules[a[0].i]);
			break;
		case eOhplGa13bOp_ExitEnd: OhplA13bLog("exit end"); break;
		case eOhplGa13bOp_Run: mpEngine->Run(); break;
		case eOhplGa13bOp_Reset: mpEngine->GetUpdater()->BroadcastMessageToAll(eUpdateableMessage_Reset); break;
		case eOhplGa13bOp_ModuleMessage: mvModules[a[0].i]->LuxRunMessage((eLuxUpdateableMessage)a[1].i, (void*)a[2].p); break;
		}
	}
}

bool cLuxBase::StartGame(const tString& asFile, const tString& asFolder, const tString& asStartPos)
{
	///////////////////////////////////////
	// Draw loading screen
	mpLoadScreenHandler->DrawMenuScreen();

	///////////////////
	//Reset everything
	mpEngine->GetUpdater()->BroadcastMessageToAll(eUpdateableMessage_Reset);
	mpProgressLogHandler->CreateAndResetLogFile();

	///////////////////
	//Get map file, folder and start pos
	OhplGa9StartArgs startArgs = {};
	startArgs.file = OhplGa9StrOf(asFile);
	startArgs.folder = OhplGa9StrOf(asFolder);
	startArgs.pos = OhplGa9StrOf(asStartPos);
	startArgs.has_story = mpCustomStory != NULL;
	if(mpCustomStory)
	{
		startArgs.story_map = OhplGa9StrOf(mpCustomStory->msStartMap);
		startArgs.story_folder = OhplGa9StrOf(mpCustomStory->msMapsFolder);
		startArgs.story_pos = OhplGa9StrOf(mpCustomStory->msStartPos);
	}
	tString sDefFile = LuxAppS(eOhplLuxText_StartMapFile), sDefFolder = LuxAppS(eOhplLuxText_StartMapFolder), sDefPos = LuxAppS(eOhplLuxText_StartMapPos);
	startArgs.def_file = OhplGa9StrOf(sDefFile);
	startArgs.def_folder = OhplGa9StrOf(sDefFolder);
	startArgs.def_pos = OhplGa9StrOf(sDefPos);
	startArgs.ptest = gpBase->mbPTestActivated;

	tString sMapFile, sMapFolder, sStartPos;
	auto userCall = [&](uint32_t op, const OhplGa9Arg *a, size_t, OhplGa9Ret *r)
	{
		if(op == eOhplGa9Op_MapFolder) mpMapHandler->SetMapFolder(OhplGa9GetS(a[0]));
		else OhplGa9CfgCall(mpUserConfig, op, a, r);
	};
	auto startEmit = [&](uint32_t tag, const void *p, size_t n)
	{
		switch(tag)
		{
		case eOhplGa9Tag_StartFile: sMapFile = OhplGa9EmitS(p, n); break;
		case eOhplGa9Tag_StartFolder: sMapFolder = OhplGa9EmitS(p, n); break;
		case eOhplGa9Tag_StartPos: sStartPos = OhplGa9EmitS(p, n); break;
		}
	};
	ohpl_ga9_resolve_start(&userCall, OhplGa9CallOf<decltype(userCall)>::Fn(), &startArgs, OhplGa9EmitOf<decltype(startEmit)>::Fn(), &startEmit);

	//////////////////
	//Global script
	mpGlobalDataHandler->LoadAndInitGlobalScript();
	
	//////////////////
	//Load map
	cLuxMap *pMap = mpMapHandler->LoadMap(sMapFile, true);
	mpMapHandler->SetCurrentMap(pMap, true, true, sStartPos);
	
	///////////////////
	//Send message that game has been started.
	ohpl_lux_module_message(eLuxUpdateableMessage_OnGameStart, NULL);

	return true;
}

//-----------------------------------------------------------------------

bool cLuxBase::StartCustomStory()
{
	if(mpCustomStory)
		return mpCustomStory->StartGame();

	return false;
}

//-----------------------------------------------------------------------

//////////////////////////////////////////////////////////////////////////
// PRIVATE METHODS
//////////////////////////////////////////////////////////////////////////

//#define LOG_CRC 0

//-----------------------------------------------------------------------

bool cLuxBase::InitEngine()
{
	// crash_flag stays unraised: the launcher replaced it
	cEngineInitVars vars;
	auto call = [&](uint32_t op, const OhplGa9Arg *a, size_t, OhplGa9Ret *r)
	{
		if(op <= eOhplGa9Op_CfgSetStr)
		{
			OhplGa9CfgCall(mpMainConfig, op, a, r);
			return;
		}
		switch(op)
		{
		case eOhplGa13bOp_QGameName: OhplGa9RetS(r, LuxAppS(eOhplLuxText_GameName)); break;
		case eOhplGa13bOp_QRenderer: OhplGa9RetS(r, mpConfigHandler->Renderer()); break;
		case eOhplGa13bOp_QColor: OhplGa9RetS(r, mpConfigHandler->ColorOutput()); break;
		case eOhplGa13bOp_QDefaultLang: OhplGa9RetS(r, LuxAppS(eOhplLuxText_DefaultGameLanguage)); break;
		case eOhplGa13bOp_EVars:
			OhplA13bLog("engine vars screen=%dx%d display=%d fullscreen=%d caption='%s' renderer=%s color=%s paperWhite=%.9g peakNits=%.9g",
				(int)a[0].i, (int)a[1].i, (int)a[2].i, (int)a[3].i, (OhplGa9GetS(a[8]) + " Loading...").c_str(), OhplGa9GetS(a[6]).c_str(),
				OhplGa9GetS(a[7]).c_str(), a[4].f, a[5].f);
			vars.mGraphics.mvScreenSize = cVector2l((int)a[0].i, (int)a[1].i);
			vars.mGraphics.mlDisplay = (int)a[2].i;
			vars.mGraphics.mbFullscreen = a[3].i != 0;
			vars.mGraphics.msWindowCaption = OhplGa9GetS(a[8]) + " Loading...";
			vars.mGraphics.msRenderer = OhplGa9GetS(a[6]);
			vars.mGraphics.msColorOutput = OhplGa9GetS(a[7]);
			vars.mGraphics.mfPaperWhite = a[4].f;
			vars.mGraphics.mfPeakNits = a[5].f;
			break;
		case eOhplGa13bOp_ESound:
			OhplA13bLog("engine sound dev=%d channels=%d streamBuffers=%d streamBufferSize=%d", (int)a[0].i, (int)a[1].i, (int)a[2].i, (int)a[3].i);
			vars.mSound.mlSoundDeviceID = (int)a[0].i;
			vars.mSound.mlMaxChannels = (int)a[1].i;
			vars.mSound.mlStreamBufferCount = (int)a[2].i;
			vars.mSound.mlStreamBufferSize = (int)a[3].i;
			// Sound device filter set here (if needed)
#if defined(WIN32)
			iLowLevelSound::SetSoundDeviceNameFilter("software");
#endif
			break;
		case eOhplGa13bOp_EStaticA:
			OhplA13bLog("static shadowQuality=%d shadowRes=%d parallaxQuality=%d parallax=%d guiScale=%d refraction=%d", (int)a[0].i, (int)a[1].i, (int)a[2].i,
				(int)a[3].i, (int)a[4].i, (int)a[5].i);
			iRenderer::SetShadowMapQuality((eShadowMapQuality)a[0].i);
			iRenderer::SetShadowMapResolution((eShadowMapResolution)a[1].i);
			iRenderer::SetParallaxQuality((eParallaxQuality)a[2].i);
			iRenderer::SetParallaxEnabled(a[3].i != 0);
			// before any cGuiSet exists; sets bake the scale in
			cGuiSet::SetGlobalGuiScale((float)a[4].i);
			iRenderer::SetRefractionEnabled(a[5].i != 0);
			break;
		case eOhplGa13bOp_EStaticSsao:
			OhplA13bLog("static ssaoDiv=%d ssaoSamples=%d ssao=%d", (int)a[0].i, (int)a[1].i, (int)a[2].i);
			cRendererDeferred::SetSSAOBufferSizeDiv((int)a[0].i);
			cRendererDeferred::SetSSAONumOfSamples((int)a[1].i);
			cRendererDeferred::SetSSAOLoaded(a[2].i != 0);
			break;
		case eOhplGa13bOp_EGBuffer:
			cRendererDeferred::SetGBufferType((eDeferredGBuffer)a[0].i);
			cRendererDeferred::SetNumOfGBufferTextures((int)a[1].i);
			break;
		case eOhplGa13bOp_EStaticMisc:
			OhplA13bLog("static edgeSmooth=%d occlusionLights=%d sm34off=%d forceCache=%d compressed=0", (int)a[0].i, (int)a[1].i, (int)a[2].i, (int)a[3].i);
			cRendererDeferred::SetEdgeSmoothLoaded(a[0].i != 0);
			cRendererDeferred::SetOcclusionTestLargeLights(a[1].i != 0);
			iLowLevelGraphics::SetForceShaderModel3And4Off(a[2].i != 0);
			cResources::SetForceCacheLoadingAndSkipSaving(a[3].i != 0);
			cResources::SetCreateAndLoadCompressedMaps(false);
			break;
		case eOhplGa13bOp_ECreate:
			OhplA13bLog("engine create");
			mpEngine = CreateHPLEngine(eHplAPI_OpenGL, eHplSetup_All, &vars);
			break;
		case eOhplGa13bOp_EVsync:
			OhplA13bLog("engine vsync=%d adaptive=%d", (int)a[0].i, (int)a[1].i);
			mpEngine->GetGraphics()->GetLowLevel()->SetVsyncActive(a[0].i != 0, a[1].i != 0);
			break;
		case eOhplGa13bOp_EGamma: mpEngine->GetGraphics()->GetLowLevel()->SetGammaCorrection(a[0].f); break;
		case eOhplGa13bOp_ELimitFps: mpEngine->SetLimitFPS(a[0].i != 0); break;
		case eOhplGa13bOp_EWaitFocus: mpEngine->SetWaitIfAppOutOfFocus(a[0].i != 0); break;
		case eOhplGa13bOp_EMaterial:
		{
			OhplA13bLog("engine material quality=%d filter=%d anisotropy=%.9g", (int)a[0].i, (int)a[1].i, a[2].f);
			cMaterialManager* pMatMgr = mpEngine->GetResources()->GetMaterialManager();
			pMatMgr->SetTextureSizeDownScaleLevel((int)a[0].i);
			pMatMgr->SetTextureFilter((eTextureFilter)a[1].i);
			pMatMgr->SetTextureAnisotropy(a[2].f);
			break;
		}
		case eOhplGa13bOp_EVolume: mpEngine->GetSound()->GetLowLevel()->SetVolume(a[0].f); break;
		case eOhplGa13bOp_EResources:
		{
			tString sFile = LuxAppS(eOhplLuxText_Resources);
			tWString sUserDir = LuxAppW(eOhplLuxText_UserResourceDir);
			OhplA13bLog("engine resourceDirs %s userdir=%s", sFile.c_str(), cString::To8Char(sUserDir).c_str());
			mpEngine->GetResources()->LoadResourceDirsFile(sFile, sUserDir);
			break;
		}
		case eOhplGa13bOp_ESurface:
		{
			tString sFile = LuxAppS(eOhplLuxText_Materials);
			OhplA13bLog("engine surfaceData %s", sFile.c_str());
			mpEngine->GetPhysics()->LoadSurfaceData(sFile);
			break;
		}
		case eOhplGa13bOp_ELanguageBegin: OhplA13bLog("engine language"); break;
		case eOhplGa13bOp_ELanguage: LoadLanguage(OhplGa9GetS(a[0])); break;
		case eOhplGa13bOp_EFastload:
			OhplA13bLog("engine fastload");
			mpEngine->GetResources()->GetMeshManager()->SetFastloadMaterial("fastload_material.mat");
			break;
		case eOhplGa13bOp_ESoundDevice:
			mpConfigHandler->mlSoundDevID = mpEngine->GetSound()->GetLowLevel()->GetCurrentSoundDevice()->GetID();
			OhplA13bLog("engine sounddev %d", mpConfigHandler->mlSoundDevID);
			break;
		}
	};
	return ohpl_ga13b_init_engine(&call, OhplGa9CallOf<decltype(call)>::Fn(), mpConfigHandler->Nums());
}

void cLuxBase::ExitEngine()
{
	if(mpEngine) DestroyHPLEngine(mpEngine);
}

//-----------------------------------------------------------------------

bool cLuxBase::InitGame()
{
	auto module = [&](iLuxUpdateable *apModule, const tString &asContainer) -> iLuxUpdateable*
	{
		if(asContainer.empty()) AddGlobalModule(apModule);
		else AddModule(apModule, asContainer);
		OhplA13bLog("module %s container=%s", apModule->GetName().c_str(), asContainer.empty() ? "<global>" : asContainer.c_str());
		return apModule;
	};
	auto call = [&](uint32_t op, const OhplGa9Arg *a, size_t nargs, OhplGa9Ret *r)
	{
		switch(op)
		{
		case eOhplGa13bOp_QCurrentLang: OhplGa9RetS(r, msCurrentLanguage); break;
		case eOhplGa13bOp_GHud:
#ifdef LUX_DEMO_VERSION
			Log("- DEMO VERSION -\n");
#endif
			OhplA13bLog("game hud");
			mvHudVirtualCenterSize = cVector2f(800,600);
			LuxCalcGuiSetScreenOffset(mvHudVirtualCenterSize, mvHudVirtualSize, mvHudVirtualOffset);
			mvHudVirtualStartPos = cVector3f(-mvHudVirtualOffset.x,-mvHudVirtualOffset.y,0);

			mpGameHudSet = mpEngine->GetGui()->CreateSet("GameHud",NULL);
			// fixed 800x600 layout: exempt from GuiScale
			mpGameHudSet->SetVirtualSize(mvHudVirtualSize,-1000, 1000, mvHudVirtualOffset, true);
			mpGameDebugSet = mpEngine->GetGui()->CreateSet("GameDebug",NULL);
			mpGameDebugSet->SetDrawPriority(1);
			mpGameHudSet->SetDrawPriority(0);
			break;
		case eOhplGa13bOp_GFont: mpDefaultFont = mpEngine->GetResources()->GetFontManager()->CreateFontData(OhplGa9GetS(a[0])); break;
		case eOhplGa13bOp_GContainers:
		{
			tString sLog = "containers";
			for(size_t i=0; i<nargs; ++i)
			{
				sLog += " " + OhplGa9GetS(a[i]);
				mpEngine->GetUpdater()->AddContainer(OhplGa9GetS(a[i]));
			}
			OhplA13bLog("%s", sLog.c_str());
#ifdef LUX_DEMO_VERSION
			mpEngine->GetUpdater()->AddContainer("DemoEnd");
#endif
			break;
		}
		case eOhplGa13bOp_GModule:
		{
			tString sC = OhplGa9GetS(a[1]);
			switch(a[0].i)
			{
			case 0: mpInputHandler = (cLuxInputHandler*)module(hplNew(cLuxInputHandler, ()), sC); break;
			case 1: mpHelpFuncs = (cLuxHelpFuncs*)module(hplNew(cLuxHelpFuncs, ()), sC); break;
			case 2: mpSaveHandler = (cLuxSaveHandler*)module(hplNew(cLuxSaveHandler, ()), sC); break;
			case 3: mpScriptHandler = (cLuxScriptHandler*)module(hplNew(cLuxScriptHandler, ()), sC); break;
			case 4: mpProgressLogHandler = (cLuxProgressLogHandler*)module(hplNew(cLuxProgressLogHandler, ()), sC); break;
			case 5: mpMapHandler = (cLuxMapHandler*)module(hplNew(cLuxMapHandler, ()), sC); break;
			case 6: mpMapHelper = (cLuxMapHelper*)module(hplNew(cLuxMapHelper, ()), sC); break;
			case 7: mpPlayer = (cLuxPlayer*)module(hplNew(cLuxPlayer, ()), sC); break;
			case 8: mpInsanityHandler = (cLuxInsanityHandler*)module(hplNew(cLuxInsanityHandler, ()), sC); break;
			case 9: mpDebugHandler = (cLuxDebugHandler*)module(hplNew(cLuxDebugHandler, ()), sC); break;
			case 10: mpEffectRenderer = (cLuxEffectRenderer*)module(hplNew(cLuxEffectRenderer, ()), sC); break;
			case 11: mpMusicHandler = (cLuxMusicHandler*)module(hplNew(cLuxMusicHandler, ()), sC); break;
			case 12: mpMessageHandler = (cLuxMessageHandler*)module(hplNew(cLuxMessageHandler, ()), sC); break;
			case 13: mpEffectHandler = (cLuxEffectHandler*)module(hplNew(cLuxEffectHandler, ()), sC); break;
			case 14: mpCompletionCountHandler = (cLuxCompletionCountHandler*)module(hplNew(cLuxCompletionCountHandler, ()), sC); break;
			case 15: mpGlobalDataHandler = (cLuxGlobalDataHandler*)module(hplNew(cLuxGlobalDataHandler, ()), sC); break;
			case 16: mpHintHandler = (cLuxHintHandler*)module(hplNew(cLuxHintHandler, ()), sC); break;
			case 17: mpPostEffectHandler = (cLuxPostEffectHandler*)module(hplNew(cLuxPostEffectHandler, ()), sC); break;
			case 18: mpAchievementHandler = (iLuxAchievementHandler*)module(hplNew(iLuxAchievementHandler, ()), sC); break;
			case 19: mpPreMenu = (cLuxPreMenu*)module(hplNew(cLuxPreMenu, ()), sC); break;
			case 20: mpMainMenu = (cLuxMainMenu*)module(hplNew(cLuxMainMenu, ()), sC); break;
			case 21: mpInventory = (cLuxInventory*)module(hplNew(cLuxInventory, ()), sC); break;
			case 22: mpJournal = (cLuxJournal*)module(hplNew(cLuxJournal, ()), sC); break;
			case 23:
#ifndef LUX_DEMO_VERSION
				mpCredits = (cLuxCredits*)module(hplNew(cLuxCredits, ()), sC);
#endif
				break;
			case 24:
				mpDemoEnd = NULL;
#ifdef LUX_DEMO_VERSION
				mpDemoEnd = (cLuxDemoEnd*)module(hplNew(cLuxDemoEnd, ()), sC);
#endif
				break;
			case 25: mpLoadScreenHandler = (cLuxLoadScreenHandler*)module(hplNew(cLuxLoadScreenHandler, ()), sC); break;
			}
			break;
		}
		case eOhplGa13bOp_GAchievements:
			OhplA13bLog("achievements");
			r->i = mpAchievementHandler != NULL;
			break;
		case eOhplGa13bOp_GAchievement: mpAchievementHandler->CreateAchievement((eLuxAchievement)a[0].i, OhplGa9GetS(a[1])); break;
		case eOhplGa13bOp_GAchievementsEnd: mpAchievementHandler->RegisterAchievements(); break;
		case eOhplGa13bOp_GReset:
			OhplA13bLog("reset all");
			// Make sure all of the modules are reset!
			mpEngine->GetUpdater()->BroadcastMessageToAll(eUpdateableMessage_Reset);
			break;
		case eOhplGa13bOp_GLoader:
		{
			tString sKey = OhplGa9GetS(a[2]);
			cResources *pRes = mpEngine->GetResources();
#define LUX_ENTITY_LOADER(aClass) { OhplA13bLog("loader entity %s %s", #aClass, sKey.c_str()); pRes->AddEntityLoader(hplNew(aClass, (sKey))); }
#define LUX_PROP_LOADER_RS(aType, aName) { OhplA13bLog("loader entity %s %s", aName, sKey.c_str()); pRes->AddEntityLoader(hplNew(cLuxPropLoaderRs, (sKey, aType))); }
#define LUX_ENEMY_LOADER_RS(aName, aType) { OhplA13bLog("loader entity %s %s", #aName, sKey.c_str()); pRes->AddEntityLoader(hplNew(iLuxEnemyLoader, (sKey, aType))); }
#define LUX_AREA_LOADER_RS(aType, aName) { OhplA13bLog("loader area %s %s", aName, sKey.c_str()); pRes->AddAreaLoader(hplNew(cLuxAreaLoaderRs, (sKey, aType))); }
#define LUX_AREA_LOADER(aClass) { OhplA13bLog("loader area %s %s", #aClass, sKey.c_str()); pRes->AddAreaLoader(hplNew(aClass, (sKey))); }
			if(a[0].i == 0)
			{
				switch(a[1].i)
				{
				case 0: LUX_ENTITY_LOADER(cLuxStaticPropLoader) break;
				case 1: LUX_ENTITY_LOADER(cLuxPropLoader_Object) break;
				case 2: LUX_PROP_LOADER_RS(eLuxPropType_SwingDoor, "cLuxPropLoader_SwingDoor") break;
				case 3: LUX_PROP_LOADER_RS(eLuxPropType_Lever, "cLuxPropLoader_Lever") break;
				case 4: LUX_PROP_LOADER_RS(eLuxPropType_Wheel, "cLuxPropLoader_Wheel") break;
				case 5: LUX_PROP_LOADER_RS(eLuxPropType_Lamp, "cLuxPropLoader_Lamp") break;
				case 6: LUX_PROP_LOADER_RS(eLuxPropType_Photocell, "cLuxPropLoader_Photocell") break;
				case 7: LUX_PROP_LOADER_RS(eLuxPropType_MoveObject, "cLuxPropLoader_MoveObject") break;
				case 8: LUX_PROP_LOADER_RS(eLuxPropType_Item, "cLuxPropLoader_Item") break;
				case 9: LUX_PROP_LOADER_RS(eLuxPropType_Chest, "cLuxPropLoader_Chest") break;
				case 10: LUX_PROP_LOADER_RS(eLuxPropType_LevelDoor, "cLuxPropLoader_LevelDoor") break;
				case 11: LUX_PROP_LOADER_RS(eLuxPropType_Button, "cLuxPropLoader_Button") break;
				case 12: LUX_PROP_LOADER_RS(eLuxPropType_OilBarrel, "cLuxPropLoader_OilBarrel") break;
#ifndef LUX_DEMO_VERSION
				case 13: LUX_PROP_LOADER_RS(eLuxPropType_EmotionStone, "cLuxPropLoader_EmotionStone") break;
				case 14: LUX_ENTITY_LOADER(cLuxPropLoader_NPC) break;
				case 15: LUX_PROP_LOADER_RS(eLuxPropType_MultiSlider, "cLuxPropLoader_MultiSlider") break;
#endif
				case 16: LUX_ENTITY_LOADER(cLuxPropLoader_Critter_Bug) break;
				case 17: LUX_ENTITY_LOADER(cLuxPropLoader_Critter_Spider) break;
				case 18: LUX_ENEMY_LOADER_RS(cLuxEnemyLoader_Grunt, eLuxEnemyType_Grunt) break;
				case 19: LUX_ENEMY_LOADER_RS(cLuxEnemyLoader_WaterLurker, eLuxEnemyType_WaterLurker) break;
				case 20: LUX_ENEMY_LOADER_RS(cLuxEnemyLoader_ManPig, eLuxEnemyType_ManPig) break;
#ifndef LUX_DEMO_VERSION
				case 21: LUX_ENTITY_LOADER(cLuxCommentaryIconLoader) break;
#endif
				}
			}
			else
			{
				switch(a[1].i)
				{
				case 0: LUX_AREA_LOADER(cLuxAreaNodeLoader_PlayerStart) break;
				case 1: LUX_AREA_LOADER(cLuxAreaNodeLoader_PathNode) break;
				case 2: LUX_AREA_LOADER(cLuxAreaNodeLoader_PosNode) break;
				case 3: LUX_AREA_LOADER_RS(eLuxAreaType_Script, "cLuxAreaLoader_Script") break;
				case 4: LUX_AREA_LOADER_RS(eLuxAreaType_Flashback, "cLuxAreaLoader_Flashback") break;
#ifndef LUX_DEMO_VERSION
				case 5: LUX_AREA_LOADER_RS(eLuxAreaType_Ladder, "cLuxAreaLoader_Ladder") break;
#endif
				case 6: LUX_AREA_LOADER_RS(eLuxAreaType_Liquid, "cLuxAreaLoader_Liquid") break;
#ifndef LUX_DEMO_VERSION
				case 7: LUX_AREA_LOADER_RS(eLuxAreaType_Sticky, "cLuxAreaLoader_Sticky") break;
#endif
				case 8: LUX_AREA_LOADER_RS(eLuxAreaType_Insanity, "cLuxAreaLoader_Insanity") break;
				case 9: LUX_AREA_LOADER_RS(eLuxAreaType_Examine, "cLuxAreaLoader_Examine") break;
				case 10: LUX_AREA_LOADER_RS(eLuxAreaType_Sign, "cLuxAreaLoader_Sign") break;
				case 11: LUX_AREA_LOADER_RS(eLuxAreaType_SlimeDamage, "cLuxAreaLoader_SlimeDamage") break;
				case 12: LUX_AREA_LOADER_RS(-1, "cLuxAreaRopeLoader") break;
				}
			}
#undef LUX_ENTITY_LOADER
#undef LUX_AREA_LOADER
#undef LUX_PROP_LOADER_RS
#undef LUX_AREA_LOADER_RS
			break;
		}
		case eOhplGa13bOp_GMessage:
			if(a[0].i == 0)
			{
				OhplA13bLog("message LoadFonts");
				ohpl_lux_module_message(eLuxUpdateableMessage_LoadFonts, NULL);
			}
			else
			{
				// LoadMainConfig for game modules, couldn't be run before
				OhplA13bLog("message LoadMainConfig");
				ohpl_lux_module_message(eLuxUpdateableMessage_LoadMainConfig, NULL);
			}
			break;
		}
	};
	return ohpl_ga13b_init_game(&call, OhplGa9CallOf<decltype(call)>::Fn());
}

//-----------------------------------------------------------------------

void cLuxBase::InitOver()
{
	//Set proper caption when loading is done.
    gpBase->mpEngine->GetGraphics()->GetLowLevel()->SetWindowCaption(LuxAppS(eOhplLuxText_GameName));

}

//-----------------------------------------------------------------------

bool cLuxBase::CreateProfile(const tWString& asName)
{
	tWString sPath, sBaseSave = LuxAppW(eOhplLuxText_BaseSave);
	auto emit = [&](uint32_t tag, const void *p, size_t n) { sPath = OhplGa9EmitW(p, n); };

	if(ohpl_ga9_profile_folder(OhplGa9StrOfW(sBaseSave), OhplGa9StrOfW(asName),
								cPlatform::FolderExists(sBaseSave + asName + _W("/")),
								OhplGa9EmitOf<decltype(emit)>::Fn(), &emit) == false)
		return false;

	cPlatform::CreateFolder(sPath);

	return true;
}

void cLuxBase::SetProfile(const tWString& asName)
{
	tWString sBaseSave = LuxAppW(eOhplLuxText_BaseSave), sBaseConfig = LuxAppW(eOhplLuxText_BaseConfig);
	auto emit = [&](uint32_t tag, const void *p, size_t n)
	{
		switch(tag)
		{
		case eOhplGa9Tag_ProfileSavePrevious:
			//If a profile is already set, save it.
			if(n)
			{
				// Commented out cos there's no language setting in user config now
				//Save the config files
				Log(" Saving user config.\n");
				mpUserConfig->Save();
				if(mpUserKeyConfig)
					mpUserKeyConfig->Save();
			}
			break;
		case eOhplGa9Tag_ProfileMainSave: msMainProfileSavePath = OhplGa9EmitW(p, n); break;
		case eOhplGa9Tag_ProfileSave: msProfileSavePath = OhplGa9EmitW(p, n); break;
		}
	};
	ohpl_ga9_set_profile(OhplGa9StrOfW(msProfileName), mpUserConfig != NULL, OhplGa9StrOfW(asName),
							OhplGa9StrOfW(sBaseSave), OhplGa9StrOfW(sBaseConfig),
							OhplGa9EmitOf<decltype(emit)>::Fn(), &emit);

	msProfileName = asName;
	if(msProfileName!=_W(""))
	{
		Log(" Setting profile: '%s' Path: '%s'\n",cString::To8Char(asName).c_str(), cString::To8Char(msMainProfileSavePath).c_str());
	}
}

//-----------------------------------------------------------------------

void cLuxBase::PreloadSound(const tString &asFile)
{
	if(asFile=="") return;
	gpBase->mpEngine->GetResources()->GetSoundEntityManager()->Preload(asFile);
}

void cLuxBase::PreloadParticleSystem(const tString &asFile)
{
	if(asFile=="") return;
	gpBase->mpEngine->GetResources()->GetParticleManager()->Preload(asFile);	
}

//-----------------------------------------------------------------------

void cLuxBase::SetCustomStory(cLuxCustomStorySettings* apCustomStory)
{
	//Debug
	//Log("Trying to set custom story 0x%x\n", apCustomStory);

	if(mpCustomStory==apCustomStory)
		return;

	//Debug
	//Log(" Not current one, setting up\n", apCustomStory);

	if(mpCustomStory)
	{
		hplDelete(mpCustomStory);
		mpCustomStory = NULL;
	}

	mpCustomStory = apCustomStory;

	if(mpCustomStory)
	{
		auto emit = [&](uint32_t tag, const void *p, size_t n) { msProfileSavePath = OhplGa9EmitW(p, n); };
		ohpl_ga9_custom_story_save_path((const uint32_t*)msMainProfileSavePath.data(), msMainProfileSavePath.size(),
										(const uint32_t*)mpCustomStory->msStoryRootFolder.data(), mpCustomStory->msStoryRootFolder.size(),
										OhplGa9EmitOf<decltype(emit)>::Fn(), &emit);

		mpEngine->GetResources()->AddResourceDir(mpCustomStory->msStoryRootFolder, true);
	}
	else
		msProfileSavePath = msMainProfileSavePath;

	LoadLanguage(msCurrentLanguage, true);
}

//-----------------------------------------------------------------------

bool cLuxBase::LoadLanguage(const tString& asName, bool abForceReload)
{
	cResources *pResources = mpEngine->GetResources();

	tString sStoryRoot, sExtraPrefix, sDefaultExtra;
	OhplGa9LangArgs args = {};
	args.name = OhplGa9StrOf(asName);
	args.force = abForceReload;
	args.current = OhplGa9StrOf(msCurrentLanguage);
	args.has_story = mpCustomStory != NULL;
	if(mpCustomStory)
	{
		sStoryRoot = cString::To8Char(mpCustomStory->msStoryRootFolder);
		args.story_root = OhplGa9StrOf(sStoryRoot);
		args.story_prefix = OhplGa9StrOf(mpCustomStory->msExtraLangFilePrefix);
		args.story_default = OhplGa9StrOf(mpCustomStory->msDefaultExtraLanguage);
	}
	tString sGameFolder = LuxAppS(eOhplLuxText_GameLanguageFolder), sBaseFolder = LuxAppS(eOhplLuxText_BaseLanguageFolder);
	tString sDefaultGame = LuxAppS(eOhplLuxText_DefaultGameLanguage), sDefaultBase = LuxAppS(eOhplLuxText_DefaultBaseLanguage);
	args.game_folder = OhplGa9StrOf(sGameFolder);
	args.base_folder = OhplGa9StrOf(sBaseFolder);
	args.default_game = OhplGa9StrOf(sDefaultGame);
	args.default_base = OhplGa9StrOf(sDefaultBase);

	auto call = [&](uint32_t op, const OhplGa9Arg *a, size_t, OhplGa9Ret *r)
	{
		switch(op)
		{
		case eOhplGa9Op_LangClear: pResources->ClearTranslations(); break;
		case eOhplGa9Op_LangFound: r->i = gpBase->mpEngine->GetResources()->GetFileSearcher()->GetFilePath(OhplGa9GetS(a[0])) != _W(""); break;
		case eOhplGa9Op_LangAdd:
			if(a[2].i) pResources->AddLanguageFile(OhplGa9GetS(a[0]), a[1].i != 0, LuxAppW(eOhplLuxText_UserResourceDir));
			else pResources->AddLanguageFile(OhplGa9GetS(a[0]), a[1].i != 0);
			break;
		}
	};
	tString sNewLanguage;
	auto emit = [&](uint32_t tag, const void *p, size_t n) { sNewLanguage = OhplGa9EmitS(p, n); };
	if(ohpl_ga9_load_language(&call, OhplGa9CallOf<decltype(call)>::Fn(), &args, OhplGa9EmitOf<decltype(emit)>::Fn(), &emit) == false)
		return false;

	msCurrentLanguage = sNewLanguage;

	return true;
}


//-----------------------------------------------------------------------


iLuxUpdateable* cLuxBase::AddModule(iLuxUpdateable *apModule, const tString& asContainer)
{
	mpEngine->GetUpdater()->AddUpdate(asContainer, apModule);
	mvModules.push_back(apModule);
	return apModule;
}

iLuxUpdateable* cLuxBase::AddGlobalModule(iLuxUpdateable *apModule)
{
	mpEngine->GetUpdater()->AddGlobalUpdate(apModule);
	mvModules.push_back(apModule);
	return apModule;
}
//-----------------------------------------------------------------------

void cLuxBase::RaiseFirstStartFlag()
{
	if(CheckFirstStartFlag())
		return;

	FILE* pFirstStartFlagFile = cPlatform::OpenFile(LuxAppW(eOhplLuxText_FirstStartFlag).c_str(), _W("w"));
	fclose(pFirstStartFlagFile);
}

bool cLuxBase::CheckFirstStartFlag()
{
	return cPlatform::FileExists(LuxAppW(eOhplLuxText_FirstStartFlag));
}
