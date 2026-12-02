#include "LuxPlayer.h"
#include "LuxMoveState_Normal.h"
#include "LuxMapHandler.h"
#include "LuxMap.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static FILE *gpMovOut = NULL;
static int glMovTick = 0;
static float gfMovStep = 0;

static void MovF(const char *asName, float afX)
{
	unsigned u;
	memcpy(&u, &afX, 4);
	fprintf(gpMovOut, " %s=%08x", asName, u);
}

static void MovV(const char *asName, const cVector3f &avX)
{
	fprintf(gpMovOut, " %s", asName);
	MovF("", avX.x);
	MovF("", avX.y);
	MovF("", avX.z);
}

static FILE *MovOut()
{
	static bool bInit = false;
	if(bInit == false)
	{
		bInit = true;
		const char *sPath = getenv("OHPL_MOV_DUMP");
		if(sPath && *sPath) gpMovOut = fopen(sPath, "w");
	}
	return gpMovOut;
}

static void MovScript(cLuxPlayer *p, int f)
{
	iCharacterBody *pBody = p->GetCharacterBody();
	if(f == 2) p->SetCrouchDisabled(false);
	if(f >= 10 && f < 50) p->Move(eCharDir_Forward, 1.0f);
	if(f == 30) p->Move(eCharDir_Right, 0.5f);
	if(f == 50) p->Run(true);
	if(f >= 50 && f < 90) p->Move(eCharDir_Forward, 1.0f);
	if(f == 90) p->Run(false);
	if(f == 95) p->Crouch(true);
	if(f >= 95 && f < 140) p->Move(eCharDir_Forward, 1.0f);
	if(f == 110) p->Run(true);
	if(f == 112) p->Run(false);
	if(f >= 140 && f < 160) p->Move(eCharDir_Right, -1.0f);
	if(f == 160) p->Crouch(true);
	if(f >= 165 && f < 200) p->Move(eCharDir_Forward, -1.0f);
	if(f == 200) p->Jump(true);
	if(f == 203) p->Jump(false);
	if(f >= 200 && f < 240) p->Move(eCharDir_Forward, 1.0f);
	if(f == 250) p->Crouch(true);
	if(f == 255) p->Jump(true);
	if(f == 256) p->Jump(false);
	if(f == 300) p->Run(true);
	if(f >= 300 && f < 340) p->Move(eCharDir_Forward, 1.0f);
	if(f == 320) p->Jump(true);
	if(f == 321) p->Jump(false);
	if(f == 340) p->Run(false);
	if(f == 400 || f == 430 || f == 460)
	{
		pBody->SetFeetPosition(pBody->GetFeetPosition() + cVector3f(0, 0.5f, 0));
		pBody->SetForceVelocity(cVector3f(0, f == 400 ? -11.0f : f == 430 ? -13.0f : -16.0f, 0));
	}
	if(f >= 400 && f < 480) p->Move(eCharDir_Forward, 1.0f);
	if(f == 500) { p->SetHeadPosAdd(eLuxHeadPosAdd_ClimbLedge, cVector3f(0, 0.8f, 0.3f)); p->ChangeMoveState(eLuxMoveState_ClimbLedge); }
	if(f == 560) p->ChangeMoveState(eLuxMoveState_Normal);
	if(f == 580) p->Crouch(true);
	if(f == 600) p->Crouch(true);
	if(f == 604) static_cast<cLuxMoveState_Normal*>(p->GetMoveStateData(eLuxMoveState_Normal))->SetCrouch(true);
	if(f == 606) static_cast<cLuxMoveState_Normal*>(p->GetMoveStateData(eLuxMoveState_Normal))->SetCrouch(false);
	if(f >= 610 && f < 650) p->Move(eCharDir_Forward, 1.0f);
	if(f == 630) p->SetUsesDragFootsteps(true);
	if(f == 650) p->SetIsInWater(true);
	if(f >= 650 && f < 700) p->Move(eCharDir_Forward, 1.0f);
}

void OhplMovPre(cLuxPlayer *p, float afTimeStep)
{
	if(MovOut() == NULL) return;
	if(gpBase->mpMapHandler == NULL || gpBase->mpMapHandler->GetCurrentMap() == NULL) { glMovTick = 0; return; }
	++glMovTick;
	gfMovStep = afTimeStep;
	srand((unsigned)(glMovTick * 2654435761u));
	MovScript(p, glMovTick);
}

void OhplMovPost(cLuxPlayer *p)
{
	if(MovOut() == NULL || glMovTick == 0) return;
	iCharacterBody *pBody = p->GetCharacterBody();
	cLuxMoveState_Normal *pMove = static_cast<cLuxMoveState_Normal*>(p->GetMoveStateData(eLuxMoveState_Normal));
	fprintf(gpMovOut, "f %d", glMovTick);
	MovF("dt", gfMovStep);
	fprintf(gpMovOut, " ms=%d crouch=%d run=%d", (int)p->GetCurrentMoveState(), pMove->IsCrouching() ? 1 : 0, pMove->IsRunning() ? 1 : 0);
	MovF("mmul", pMove->GetMoveSpeedMul());
	MovF("rmul", pMove->GetRunSpeedMul());
	MovF("bob", pMove->GetHeadBobCount());
	MovV("pos", pBody->GetPosition());
	MovV("fvel", pBody->GetForceVelocity());
	MovV("bobadd", p->GetHeadPosAdd(eLuxHeadPosAdd_Bob));
	MovV("ledgeadd", p->GetHeadPosAdd(eLuxHeadPosAdd_ClimbLedge));
	MovV("mainadd", p->GetHeadPosAdd(eLuxHeadPosAdd_Main));
	MovF("maxfp", pBody->GetMaxPositiveMoveSpeed(eCharDir_Forward));
	MovF("maxfn", pBody->GetMaxNegativeMoveSpeed(eCharDir_Forward));
	MovF("maxsp", pBody->GetMaxPositiveMoveSpeed(eCharDir_Right));
	MovF("maxsn", pBody->GetMaxNegativeMoveSpeed(eCharDir_Right));
	MovF("acc", pBody->GetMoveAcc(eCharDir_Forward));
	MovF("deacc", pBody->GetMoveDeacc(eCharDir_Right));
	MovF("hp", p->GetHealth());
	MovF("pitch", p->GetCamera()->GetPitch());
	fprintf(gpMovOut, " size=%d ground=%d\n", pBody->GetActiveSize(), pBody->IsOnGround() ? 1 : 0);
	fflush(gpMovOut);
	if(glMovTick == 720) { fprintf(gpMovOut, "END\n"); fflush(gpMovOut); }
}
