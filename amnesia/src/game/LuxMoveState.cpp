#include "LuxMoveState.h"

#include "LuxPlayer.h"
#include "LuxMapHandler.h"
#include "LuxMap.h"
#include "LuxHelpFuncs.h"
#include "LuxPlayerHelpers.h"

cLuxMoveStateCallback::~cLuxMoveStateCallback()
{
}

void cLuxMoveStateCallback::OnGravityCollide(iCharacterBody *apCharBody, iPhysicsBody *apBody, cCollideData *apCollideData)
{
	mpMoveState->OnGravityCollide(apCharBody, apCollideData->mvContactPoints[0].mvNormal.y);
}

cLuxMoveStateRs::cLuxMoveStateRs(cLuxPlayer *apPlayer, eLuxMoveState aKind) : mpPlayer(apPlayer), mCallback(this)
{
	OhplA3Host h = MakeHost();
	mpRs = ohpl_ms_new(&h, (int32_t)aKind);
}

cLuxMoveStateRs::~cLuxMoveStateRs()
{
	ohpl_ms_free(mpRs);
}

size_t cLuxMoveStateRs::Body()
{
	return (size_t)mpPlayer->GetCharacterBody();
}

void cLuxMoveStateRs::OnMapEnter()
{
	OhplA3Host h = MakeHost();
	ohpl_ms_map_enter(mpRs, &h, Body(), (size_t)static_cast<iCharacterBodyCallback*>(&mCallback));
}

void cLuxMoveStateRs::OnEnterState(eLuxMoveState aPrevState)
{
	OhplA3Host h = MakeHost();
	ohpl_ms_enter(mpRs, &h, Body(), (int32_t)aPrevState);
}

void cLuxMoveStateRs::OnLeaveState(eLuxMoveState aNewState)
{
	OhplA3Host h = MakeHost();
	ohpl_ms_leave(mpRs, &h, Body());
}

void cLuxMoveStateRs::Update(float afTimeStep)
{
	OhplA3Host h = MakeHost();
	ohpl_ms_update(mpRs, &h, Body(), afTimeStep);
}

void cLuxMoveStateRs::OnGravityCollide(iCharacterBody *apCharBody, float afNormalY)
{
	OhplA3Host h = MakeHost();
	ohpl_ms_gravity_collide(mpRs, &h, (size_t)apCharBody, afNormalY);
}

bool cLuxMoveStateRs::GetAllowsInteraction() { return ohpl_ms_allows_interaction(mpRs); }
bool cLuxMoveStateRs::OnMove(eCharDir aDir, float afMul) { return ohpl_ms_on_move(mpRs); }
bool cLuxMoveStateRs::OnAddYaw(float afAmount) { return true; }
bool cLuxMoveStateRs::OnAddPitch(float afAmount) { return true; }

void cLuxMoveStateRs::OnRun(bool abActive)
{
	OhplA3Host h = MakeHost();
	ohpl_ms_on_run(mpRs, &h, Body(), abActive);
}

void cLuxMoveStateRs::OnCrouch(bool abActive)
{
	OhplA3Host h = MakeHost();
	ohpl_ms_on_crouch(mpRs, &h, Body(), abActive);
}

void cLuxMoveStateRs::OnJump(bool abActive)
{
	OhplA3Host h = MakeHost();
	ohpl_ms_on_jump(mpRs, &h, Body(), abActive);
}

void cLuxMoveStateRs::Jump()
{
	OhplA3Host h = MakeHost();
	ohpl_ms_jump(mpRs, &h, Body());
}

void cLuxMoveStateRs::SetCrouch(bool abActive)
{
	OhplA3Host h = MakeHost();
	ohpl_ms_set_crouch(mpRs, &h, Body(), abActive);
}

void cLuxMoveStateRs::ResetJumping() { ohpl_ms_reset_jumping(mpRs); }
bool cLuxMoveStateRs::IsRunning() { return ohpl_ms_running(mpRs); }
bool cLuxMoveStateRs::IsCrouching() { return ohpl_ms_crouching(mpRs); }
void cLuxMoveStateRs::RestoreCrouching(bool abActive) { ohpl_ms_set_crouching(mpRs, abActive); }
float cLuxMoveStateRs::GetHeadBobCount() { return ohpl_ms_head_bob_count(mpRs); }

float cLuxMoveStateRs::GetMoveSpeedMul()
{
	OhplA3Host h = MakeHost();
	return ohpl_ms_move_speed_mul(&h);
}

float cLuxMoveStateRs::GetRunSpeedMul()
{
	OhplA3Host h = MakeHost();
	return ohpl_ms_run_speed_mul(&h);
}

int32_t cLuxMoveStateRs::HostCall(void *apCtx, uint32_t alOp, OhplA3Io *apIo)
{
	cLuxMoveStateRs *pState = (cLuxMoveStateRs*)apCtx;
	cLuxPlayer *pPlayer = pState->mpPlayer;
	OhplA3Io &io = *apIo;
	cVector3f v(io.f[0], io.f[1], io.f[2]);

	switch(alOp)
	{
	case kOhplA3Op_CFG_FLOAT: io.f[0] = gpBase->mpGameCfg->GetFloat((const char*)io.p[0], (const char*)io.p[1], io.f[0]); break;
	case kOhplMsOp_CFG_STRING:
		pState->msScratch = gpBase->mpGameCfg->GetString((const char*)io.p[0], (const char*)io.p[1], (const char*)io.p[2]);
		io.p[0] = (void*)pState->msScratch.c_str();
		break;
	case kOhplMsOp_CFG_VEC2:
	{
		cVector2f r = gpBase->mpGameCfg->GetVector2f((const char*)io.p[0], (const char*)io.p[1], 0);
		io.f[0] = r.x; io.f[1] = r.y;
		break;
	}
	case kOhplMsOp_SOUND: gpBase->mpHelpFuncs->PlayGuiSoundData((const char*)io.p[0], eSoundEntryType_World); break;
	case kOhplMsOp_FOOT:
	{
		cLuxSoundExtraData extraData;
		gpBase->mpHelpFuncs->PlayGuiSoundData((const char*)io.p[0], eSoundEntryType_World, 1, eSoundEntityType_Main, true, &extraData);
		io.f[0] = extraData.mfVolume; io.f[1] = extraData.mfMinDistance; io.f[2] = extraData.mfMaxDistance;
		break;
	}
	case kOhplMsOp_BROADCAST:
		gpBase->mpMapHandler->GetCurrentMap()->BroadcastEnemySoundMessage(v, io.f[3], io.f[4], io.f[5]);
		break;
	case kOhplMsOp_STEP_MATERIAL:
	{
		iPhysicsMaterial *pMat = pPlayer->GetCharacterBody()->GetGravityCollideMaterial();
		if(io.i[0]) pState->msScratch = pPlayer->GetWaterStepSound();
		else pState->msScratch = pMat ? pMat->GetSurfaceData()->GetStepType() : "rock";
		io.p[0] = (void*)pState->msScratch.c_str();
		break;
	}
	case kOhplMsOp_PLAYER_Q:
		switch(io.i[0])
		{
		case kOhplMsQ_CROUCH_DISABLED: return pPlayer->GetCrouchDisabled();
		case kOhplMsQ_COLLAPSE_ACTIVE: return pPlayer->GetInsanityCollapse()->IsActive();
		case kOhplMsQ_PRESSED_MOVE: return pPlayer->GetPressedMove();
		case kOhplMsQ_PRESSING_RUN: return pPlayer->IsPressingRun();
		case kOhplMsQ_INTERACTION_MUL: io.f[0] = pPlayer->GetInteractionMoveSpeedMul(); break;
		case kOhplMsQ_SCRIPT_MOVE_MUL: io.f[0] = pPlayer->GetScriptMoveSpeedMul(); break;
		case kOhplMsQ_EVENT_MOVE_MUL: io.f[0] = pPlayer->GetEventMoveSpeedMul(); break;
		case kOhplMsQ_HURT_MUL: io.f[0] = pPlayer->GetHurtMoveSpeedMul(); break;
		case kOhplMsQ_COLLAPSE_MUL: io.f[0] = pPlayer->GetInsanityCollapseSpeedMul(); break;
		case kOhplMsQ_IN_WATER: return pPlayer->IsInWater();
		case kOhplMsQ_WATER_MUL: io.f[0] = pPlayer->GetWaterSpeedMul(); break;
		case kOhplMsQ_SCRIPT_RUN_MUL: io.f[0] = pPlayer->GetScriptRunSpeedMul(); break;
		case kOhplMsQ_EVENT_RUN_MUL: io.f[0] = pPlayer->GetEventRunSpeedMul(); break;
		case kOhplMsQ_SCRIPT_JUMP_MUL: io.f[0] = pPlayer->GetScriptJumpForceMul(); break;
		case kOhplMsQ_DEFAULT_MASS: io.f[0] = pPlayer->GetDefaultMass(); break;
		case kOhplMsQ_NO_FALL_DAMAGE: return pPlayer->GetNoFallDamage();
		case kOhplMsQ_DRAG_FOOTSTEPS: return pPlayer->UsesDragFootsteps();
		case kOhplMsQ_BODY_SIZE_Y: io.f[0] = pPlayer->GetBodySize().y; break;
		case kOhplMsQ_BODY_CROUCH_SIZE_Y: io.f[0] = pPlayer->GetBodyCrouchSize().y; break;
		case kOhplMsQ_HARD_MODE: return gpBase->mbHardMode;
		case kOhplMsQ_CAMERA_PITCH: io.f[0] = pPlayer->GetCamera()->GetPitch(); break;
		case kOhplMsQ_LEDGE_HEAD_ADD:
		{
			cVector3f r = pPlayer->GetHeadPosAdd(eLuxHeadPosAdd_ClimbLedge);
			io.f[0] = r.x; io.f[1] = r.y; io.f[2] = r.z;
			break;
		}
		case kOhplMsQ_CURRENT_MOVE_STATE: io.f[0] = (float)pPlayer->GetCurrentMoveState(); break;
		}
		break;
	case kOhplMsOp_HEAD_MOVE: pPlayer->MoveHeadPosAdd((eLuxHeadPosAdd)io.i[0], v, io.f[3], io.f[4]); break;
	case kOhplMsOp_HEAD_SET: pPlayer->SetHeadPosAdd((eLuxHeadPosAdd)io.i[0], v); break;
	case kOhplMsOp_CAM_ADD_PITCH: pPlayer->GetCamera()->AddPitch(io.f[0]); break;
	case kOhplMsOp_CHANGE_STATE: pPlayer->ChangeMoveState((eLuxMoveState)io.i[0]); break;
	case kOhplMsOp_GIVE_DAMAGE: pPlayer->GiveDamage(io.f[0], 100, eLuxDamageType_BloodSplat, false, false); break;
	case kOhplMsOp_SET_ACTIVE_SIZE: pPlayer->GetCharacterBody()->SetActiveSize(io.i[0]); break;
	case kOhplMsOp_FITS_FEET: return pPlayer->GetCharacterBody()->CheckCharacterFits(v, true, 0);
	case kOhplMsOp_SET_POSITION: pPlayer->GetCharacterBody()->SetPosition(v); break;
	case kOhplMsOp_WORLD_GRAVITY:
	{
		cVector3f r = gpBase->mpMapHandler->GetCurrentMap()->GetPhysicsWorld()->GetGravity();
		io.f[0] = r.x; io.f[1] = r.y; io.f[2] = r.z;
		break;
	}
	}
	return 0;
}
